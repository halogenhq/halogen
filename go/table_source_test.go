package halogen_test

import (
	"context"
	"net/url"
	"reflect"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	infolist "halogenhq.dev/halogen/entries"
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
	rows := []parcel{{Code: "A"}, {Code: "B"}, {Code: "C"}, {Code: "D"}}
	return halogen.SourcePage[parcel]{Rows: rows[:min(len(rows), query.Limit())]}, nil
}

func parcelKey(p *parcel) *string { return &p.Code }

func TestASourceRefusesUnsupportedTableOperationsAtBoot(t *testing.T) {
	source := halogen.NewSourceTable(&carrier{}, parcelKey, func(p *parcel) *table.Table {
		return table.New(table.NewTextColumn(&p.Code).Searchable(), table.NewTextColumn(&p.Delay).Sortable().Summarize(table.NewCustomSummary[int64]("late", db.Raw("count(delay)")))).
			Filters(table.NewTernaryFilter(&p.Delivered))
	})
	access := func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }
	panel := halogen.NewPanel("admin", access).Renderer(halogentest.NewFixtureRenderer()).Pages(halogen.NewPage[struct{}]("Parcels", access).Table(source))
	_, err := laravel.New(laravel.Options{Packages: []laravel.Package{panel}})
	if err == nil {
		t.Fatal("unsupported source accepted")
	}
	message := err.Error()
	for _, want := range []string{"sort by delay", "row key code", "cannot search", "filter delivered", "custom summary late"} {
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
	expanded := halogen.NewSourceTable(&carrier{capabilities: capabilities}, parcelKey, func(p *parcel) *table.Table {
		return table.New(table.NewTextColumn(&p.Code)).Expand(infolist.New(infolist.NewTextEntry(&p.Delay)))
	})
	access := func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }
	panel := halogen.NewPanel("admin", access).Renderer(halogentest.NewFixtureRenderer()).Pages(
		halogen.NewPage[struct{}]("Parcels", access).Table(grouped),
		halogen.NewPage[struct{}]("Rounds", access).Table(ordered),
		halogen.NewPage[struct{}]("Delays", access).Table(expanded),
	)
	_, err := laravel.New(laravel.Options{Packages: []laravel.Package{panel}})
	if err == nil {
		t.Fatal("a source with tabs, groups, reordering and an expansion boots")
	}
	for _, want := range []string{"the table has tabs, which narrow", "the table has groups, which order", "the table has Reorderable, which writes", "so remove Expand"} {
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
	panel := halogen.NewPanel("admin", access).Renderer(renderer).Pages(halogen.NewPage[struct{}]("Parcels", access).Table(source))
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})
	browser := client.Client.NewBrowser().WithContext(func(ctx context.Context) context.Context { return auth.WithUser(ctx, &staffer{ID: 7}) })
	page := browser.Get("/admin/parcels?page=9&table[page]=2&table[per_page]=8&table[sort]=-delay,delay,other&table[search]=%20express%20&table[filter][delivered]=1&table[filter][unknown]=x").AssertOK()
	halogentest.ReadFormPage(t, page)
	page.AssertProp("table.resource.recordRouteKeyName", "code")
	want := []schema.SortLevel{{Name: "delay", Descending: true}, {Name: "code"}}
	if c.user != 7 || c.asked.Offset() != 2 || c.asked.Limit() != 3 || c.asked.Search != "express" || !reflect.DeepEqual(c.asked.Sort, want) || len(c.asked.Filters) != 1 || c.asked.Filters["delivered"].Value != "1" {
		t.Fatalf("user %d, query %+v", c.user, c.asked)
	}
	if rows := page.Prop[[]any]("table.records.data"); len(rows) != 2 {
		t.Errorf("the page shows %d rows of the source's three, not the two of a page", len(rows))
	}
	// The pages around keep the list's search, sort and filters, as a
	// model's simple page does.
	query := url.Values{
		"page": {"9"}, "table[per_page]": {"8"}, "table[sort]": {"-delay,delay,other"}, "table[search]": {" express "},
		"table[filter][delivered]": {"1"}, "table[filter][unknown]": {"x"},
	}
	for prop, number := range map[string]string{"table.records.next_page_url": "3", "table.records.prev_page_url": "1"} {
		link, err := url.Parse(page.Prop[string](prop))
		if err != nil {
			t.Fatal(err)
		}
		query.Set("table[page]", number)
		if link.Path != "/admin/parcels" || !reflect.DeepEqual(link.Query(), query) {
			t.Errorf("%s is %s, not page %s of the list as it is", prop, link, number)
		}
	}
}

func TestAPagesSourceTableSumsUpTheRowsThatItsSourceReturns(t *testing.T) {
	access := func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }
	page := func(sizes ...int) *webtest.Response {
		source := halogen.NewSourceTable(&carrier{capabilities: halogen.SourceCapabilities{Sortable: []string{"code"}}}, parcelKey, func(p *parcel) *table.Table {
			return table.New(table.NewTextColumn(&p.Code).Summarize(table.NewCount())).Paginated(sizes...)
		})
		panel := halogen.NewPanel("admin", access).Renderer(halogentest.NewFixtureRenderer()).Pages(halogen.NewPage[struct{}]("Parcels", access).Table(source))
		client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})
		browser := client.Client.NewBrowser().WithContext(func(ctx context.Context) context.Context { return auth.WithUser(ctx, &staffer{ID: 7}) })
		return browser.Get("/admin/parcels").AssertOK()
	}

	// One page holds the four parcels, which the footer counts once.
	whole := page(5)
	whole.AssertProp("table.summaries.all.code.count", 4)
	if _, paged := whole.Prop[map[string]any]("table.summaries")["page"]; paged {
		t.Error("a page that holds every row sums it up twice")
	}

	// The source pages them, and the footer counts the first page's alone.
	paged := page(2)
	paged.AssertProp("table.summaries.page.code.count", 2).AssertProp("table.summaries.all", nil)
}

type delivery struct {
	Code    string   `json:"code"`
	Photo   string   `json:"photo"`
	Receipt string   `json:"receipt"`
	Damages []string `json:"damages"`
}

type deliveries struct{}

func (deliveries) Capabilities() halogen.SourceCapabilities {
	return halogen.SourceCapabilities{Sortable: []string{"code"}}
}

func (deliveries) Records(context.Context, halogen.SourceQuery, *staffer) (halogen.SourcePage[delivery], error) {
	return halogen.SourcePage[delivery]{Rows: []delivery{{Code: "A", Photo: "doors/a.png", Receipt: "receipts/a.png", Damages: []string{"damages/a.png"}}}}, nil
}

func TestASourcesTableGivesAPublicImagesURLAndNothingOfAPrivateOne(t *testing.T) {
	source := halogen.NewSourceTable(deliveries{}, func(d *delivery) *string { return &d.Code }, func(d *delivery) *table.Table {
		return table.New(
			table.NewTextColumn(&d.Code),
			table.NewImageColumn(&d.Photo).Alt("Photo").Disk("public"),
			table.NewImageColumn(&d.Receipt).Alt("Receipt").Disk("local"),
			table.NewImageColumn(&d.Damages).Alt("Damages").Disk("local"),
		)
	})
	access := func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }
	panel := halogen.NewPanel("admin", access).Renderer(halogentest.NewFixtureRenderer()).Pages(halogen.NewPage[struct{}]("Deliveries", access).Table(source))
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}}, laraveltest.FakeDisk("public", "local"))
	page := client.ActingAs(&staffer{ID: 7}).Get("/admin/deliveries").AssertOK()
	row := page.Prop[map[string]any]("table.records.data.0")
	photo, _ := row["photo"].(string)
	if !strings.HasSuffix(photo, "/doors/a.png") || row["receipt"] != nil || row["damages"] != nil {
		t.Errorf("the row is %v", row)
	}
	if strings.Contains(page.Body, "receipts/a.png") || strings.Contains(page.Body, "damages/a.png") {
		t.Error("the page holds the path of a private image")
	}
}

func TestTheRowsOfASourcesTableLeadWhereItsRecordURLSays(t *testing.T) {
	source := halogen.NewSourceTable(&carrier{capabilities: halogen.SourceCapabilities{Sortable: []string{"code"}}}, parcelKey, func(p *parcel) *table.Table {
		return table.New(table.NewTextColumn(&p.Code)).RecordURLFunc(func(_ context.Context, p *parcel) (string, error) {
			if p.Code == "A" {
				return "/tracking/A", nil
			}

			return "", nil
		})
	})
	access := func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }
	panel := halogen.NewPanel("admin", access).Renderer(halogentest.NewFixtureRenderer()).Pages(halogen.NewPage[struct{}]("Parcels", access).Table(source))
	page := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}}).ActingAs(&staffer{ID: 7}).Get("/admin/parcels").AssertOK()

	urls := page.Prop[schema.TableWidgetData]("table").RecordURLs
	if to := urls["A"]; to == nil || *to != "/tracking/A" {
		t.Errorf("the row leads to %v", to)
	}
	if to, ok := urls["B"]; !ok || to != nil {
		t.Errorf("a row without an address leads to %v", to)
	}
}

func TestASourceWithoutATotalHasNoNextPageAfterItsLastRow(t *testing.T) {
	c := &carrier{capabilities: halogen.SourceCapabilities{Sortable: []string{"code"}}}
	source := halogen.NewSourceTable(c, parcelKey, func(p *parcel) *table.Table {
		return table.New(table.NewTextColumn(&p.Code)).Paginated(5)
	})
	access := func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel("admin", access).Renderer(renderer).Pages(halogen.NewPage[struct{}]("Parcels", access).Table(source))
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})
	browser := client.Client.NewBrowser().WithContext(func(ctx context.Context) context.Context { return auth.WithUser(ctx, &staffer{ID: 7}) })
	page := browser.Get("/admin/parcels").AssertOK()
	halogentest.ReadFormPage(t, page)
	if next := page.Prop[*string]("table.records.next_page_url"); next != nil {
		t.Errorf("the source's four rows, fewer than the page's five, link a next page: %s", *next)
	}
	if rows := page.Prop[[]any]("table.records.data"); len(rows) != 4 {
		t.Errorf("the page shows %d rows, not the source's four", len(rows))
	}
}

func TestASourcesRowsCarryTheValuesOfALoadedColumn(t *testing.T) {
	calls := 0
	source := halogen.NewSourceTable(&carrier{capabilities: halogen.SourceCapabilities{Sortable: []string{"code"}}}, parcelKey, func(p *parcel) *table.Table {
		return table.New(
			table.NewTextColumn(&p.Code),
			table.NewLoadedTextColumn("depot", func(p *parcel) string { return p.Code }, func(_ context.Context, codes []string) (map[string]string, error) {
				calls++
				depots := map[string]string{}
				for _, code := range codes {
					depots[code] = "Depot " + code
				}

				return depots, nil
			}),
		)
	})
	access := func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }
	panel := halogen.NewPanel("admin", access).Renderer(halogentest.NewFixtureRenderer()).Pages(halogen.NewPage[struct{}]("Parcels", access).Table(source))
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})
	browser := client.Client.NewBrowser().WithContext(func(ctx context.Context) context.Context { return auth.WithUser(ctx, &staffer{ID: 7}) })

	page := browser.Get("/admin/parcels").AssertOK()

	page.AssertProp("table.records.data.0.depot", "Depot A").AssertProp("table.records.data.1.depot", "Depot B")
	if calls != 1 {
		t.Errorf("the page's rows took %d calls, not one", calls)
	}
}
