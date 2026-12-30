package staff

import (
	"encoding/json/v2"
	"slices"
	"strconv"
	"testing"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/admin/widgets"
	"demo/models"
	"demo/tests"
)

func widgetsOf(page *webtest.Response) []string {
	var names []string
	for _, widget := range page.Prop[[]schema.Widget]("dashboard.widgets") {
		names = append(names, widget.Name)
	}

	return names
}

func statValue(t *testing.T, stat schema.Stat) float64 {
	t.Helper()
	var value *float64
	if err := json.Unmarshal(stat.Value, &value); err != nil {
		t.Fatalf("the stat %s is %s: %v", stat.Label, stat.Value, err)
	}
	if value == nil {
		return 0
	}

	return *value
}

func total(chart schema.Chart) float64 {
	var sum float64
	for _, point := range chart.Datasets[0].Data {
		sum += point
	}

	return sum
}

// The new subscribers cover the range that the editor picks: the readers
// added at fixed moments count in the ranges that hold them, over the seed's.
func TestTheNewSubscribersCoverTheRangeThatTheEditorPicks(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	publication := tests.Forge(t, ctx)
	editor := tests.As(t, client, models.RoleEditor)
	client.TravelTo(time.Date(2026, time.December, 21, 10, 30, 0, 0, time.UTC))
	newSubscribers := func(picked string) schema.Stat {
		t.Helper()
		stat := halogentest.StatsOverviewData[widgets.AudienceOverview](t, editor.Get("/admin/forge?audience-overview[range]="+picked).AssertOK()).Stats[0]
		if want := []schema.StatRange{"7d", "30d", "90d", "mtd", "qtd"}; !slices.Equal(stat.Ranges, want) {
			t.Errorf("the new subscribers offer %v", stat.Ranges)
		}
		return stat
	}
	picks := []string{"", "7d", "90d", "mtd", "ytd"}
	before := map[string]float64{}
	for _, picked := range picks {
		before[picked] = statValue(t, newSubscribers(picked))
	}
	for i, joined := range []string{"2026-12-18T09:00:00Z", "2026-12-02T09:00:00Z", "2026-11-25T09:00:00Z", "2026-11-10T09:00:00Z", "2026-10-01T09:00:00Z"} {
		at, err := time.Parse(time.RFC3339, joined)
		if err != nil {
			t.Fatal(err)
		}
		reader := models.Subscriber{
			PublicationID: publication.ID, Email: "range.reader." + strconv.Itoa(i) + "@example.net", FirstName: "Range",
			Status: models.SubscriberStatusSubscribed, Interests: db.NewJSON([]string{}), CreatedAt: at,
		}
		if err := model.Create(ctx, &reader); err != nil {
			t.Fatal(err)
		}
	}

	// The last 30 days until the editor picks a range, and that default for
	// a range that the stat doesn't offer; the month so far counts its 21
	// days.
	for _, c := range []struct {
		picked string
		covers schema.StatRange
		added  float64
		days   int64
	}{
		{"", "30d", 3, 30},
		{"7d", "7d", 1, 7},
		{"90d", "90d", 5, 90},
		{"mtd", "mtd", 2, 21},
		{"ytd", "30d", 3, 30},
	} {
		stat := newSubscribers(c.picked)
		if stat.Range != c.covers || stat.Comparison == nil || stat.Comparison.Days != c.days {
			t.Errorf("a pick of %q covers %q and compares with %+v", c.picked, stat.Range, stat.Comparison)
		}
		if added := statValue(t, stat) - before[c.picked]; added != c.added {
			t.Errorf("a pick of %q counts %v more readers, not %v", c.picked, added, c.added)
		}
	}
}

// The editor reads the dashboard in Vietnamese: the days from and to, and the
// widgets' headings.
func TestTheDashboardReadsInTheStaffMembersLanguage(t *testing.T) {
	client := tests.New(t)
	page := tests.As(t, client, models.RoleEditor).Get("/admin/forge").AssertOK().
		AssertProp("dashboard.filters.components.0.label", "Ngày").
		AssertProp("dashboard.filters.components.0.children.0.label", "Từ").
		AssertProp("dashboard.filters.components.0.children.1.label", "Đến")
	headings := map[string]string{}
	for _, widget := range page.Prop[[]schema.Widget]("dashboard.widgets") {
		if widget.Heading != nil {
			headings[widget.Name] = *widget.Heading
		}
	}
	if headings["posts-by-category"] != "Bài đã xuất bản theo chuyên mục" || headings["pending-comments"] != "Bình luận chờ duyệt" {
		t.Errorf("the editor reads the headings %v", headings)
	}
}

func TestAWidgetTheUserMayNotSeeIsNeverComputed(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	publication := tests.Forge(t, client.Context())
	admin := tests.As(t, client, models.RoleAdmin)
	author := tests.As(t, client, models.RoleAuthor)

	// Writers see no pay and no readers.
	page := author.Get("/admin/forge").AssertOK()
	halogentest.AssertWidgetHidden[widgets.WriterFees](t, page)
	halogentest.AssertWidgetHidden[widgets.NewSubscribers](t, page)
	halogentest.AssertWidgetVisible[widgets.PostsByCategory](t, page)
	if got := widgetsOf(page); !slices.Equal(got, []string{"audience-overview", "posts-by-category", "pending-comments", "next-meetup"}) {
		t.Errorf("the author's dashboard lists %v", got)
	}
	if stats := halogentest.StatsOverviewData[widgets.AudienceOverview](t, page).Stats; len(stats) != 2 || stats[0].Label != "Pending comments" {
		t.Errorf("the author's overview shows %+v", stats)
	}
	// A partial reload that asks for them anyway finds nothing.
	page.ReloadOnly("widget:writer-fees", "widget:new-subscribers").AssertOK().
		AssertPropMissing("widget:writer-fees").
		AssertPropMissing("widget:new-subscribers")

	before := halogentest.StatsOverviewData[widgets.WriterFees](t, admin.Get("/admin/forge").AssertOK())
	writer, err := model.Query[models.User]().WhereEq("role", models.RoleAuthor).OrderBy("id").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	post := models.Post{
		PublicationID: publication.ID, UserID: writer.ID, Title: "Fees, explained", Slug: "fees-explained",
		Published: true, PublishedAt: new(date.Now(ctx).UTC().Add(-time.Minute)), Fee: new(int64(900_000_000)),
	}
	if err := model.Create(ctx, &post); err != nil {
		t.Fatal(err)
	}
	fees := halogentest.StatsOverviewData[widgets.WriterFees](t, admin.Get("/admin/forge").AssertOK())
	if fees.Stats[0].Label != "Fees" || statValue(t, fees.Stats[0])-statValue(t, before.Stats[0]) != 900_000_000 {
		t.Errorf("the fees went from %s to %s", before.Stats[0].Value, fees.Stats[0].Value)
	}
	if fees.Stats[1].Label != "Highest fee" || statValue(t, fees.Stats[1]) != 900_000_000 {
		t.Errorf("the highest fee is %s", fees.Stats[1].Value)
	}
	if numeric := fees.Stats[0].Numeric; numeric == nil || numeric.Currency == nil || *numeric.Currency != "VND" {
		t.Errorf("the fees are formatted as %+v", numeric)
	}
}

func TestTheNewSubscribersChartIsCachedForEachUser(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	publication := tests.Forge(t, client.Context())
	admin := tests.As(t, client, models.RoleAdmin)
	moderator := tests.As(t, client, models.RoleModerator)
	chart := func(browser *webtest.Client) schema.Chart {
		return halogentest.ChartData[widgets.NewSubscribers](t, browser.Get("/admin/forge").AssertOK())
	}

	first := chart(admin)
	if first.Type != schema.ChartTypeLine || len(first.Labels) != 30 {
		t.Errorf("the chart is a %s of %d days", first.Type, len(first.Labels))
	}
	reader := models.Subscriber{
		PublicationID: publication.ID, Email: "late.reader@example.net", FirstName: "Late",
		Status: models.SubscriberStatusSubscribed, Interests: db.NewJSON([]string{}),
	}
	if err := model.Create(ctx, &reader); err != nil {
		t.Fatal(err)
	}
	// The chart is cached for ten minutes, for each user.
	if got := total(chart(admin)); got != total(first) {
		t.Errorf("the admin's cached chart counts %v, not %v", got, total(first))
	}
	if got := total(chart(moderator)); got != total(first)+1 {
		t.Errorf("the moderator's chart counts %v, not %v", got, total(first)+1)
	}
}

func TestTheFiltersAreValidatedBeforeAnyWidgetReadsThem(t *testing.T) {
	client := tests.New(t)
	admin := tests.As(t, client, models.RoleAdmin)

	page := admin.Get("/admin/forge?filters[from]=2026-10-01&filters[to]=2026-10-07").AssertOK().
		AssertProp("filters", map[string]any{"from": "2026-10-01", "to": "2026-10-07"}).
		AssertProp("filterErrors", map[string]any{})
	days := halogentest.ChartData[widgets.NewSubscribers](t, page)
	if len(days.Labels) != 7 || days.Labels[0] != "2026-10-01" {
		t.Errorf("the chart covers %v", days.Labels)
	}

	// Invalid filters are refused: the form shows them with their errors,
	// and the widgets read the defaults, the last 30 days.
	refused := admin.Get("/admin/forge?filters[from]=2026-10-07&filters[to]=2026-10-01").AssertOK()
	if errors := refused.Prop[map[string]string]("filterErrors"); errors["to"] == "" {
		t.Errorf("the refused range has the errors %v", errors)
	}
	if labels := halogentest.ChartData[widgets.NewSubscribers](t, refused).Labels; len(labels) != 30 {
		t.Errorf("the refused range's chart covers %d days", len(labels))
	}
	if errors := admin.Get("/admin/forge?filters[from]=someday").AssertOK().Prop[map[string]string]("filterErrors"); errors["from"] == "" {
		t.Errorf("a day that isn't one has the errors %v", errors)
	}
}

func TestTheSectionFilterCountsItsSubsectionsAmongTheSectionsTheUserMayList(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	publication := tests.Forge(t, client.Context())
	admin := tests.As(t, client, models.RoleAdmin)
	writer, err := model.Query[models.User]().WhereEq("role", models.RoleAuthor).OrderBy("id").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	section := func(name string, parent *int64) models.Category {
		category := models.Category{PublicationID: publication.ID, Name: name, Slug: models.Slug(name), ParentID: parent}
		if err := model.Create(ctx, &category); err != nil {
			t.Fatal(err)
		}
		return category
	}
	desk := section("Dashboards desk", nil)
	alpha, beta := section("Alpha", &desk.ID), section("Beta", &desk.ID)
	for i, sub := range []int64{beta.ID, beta.ID, alpha.ID} {
		title := "Desk story " + strconv.Itoa(i)
		post := models.Post{
			PublicationID: publication.ID, UserID: writer.ID, Title: title, Slug: models.Slug(title),
			CategoryID: &desk.ID, SubcategoryID: &sub, Published: true, PublishedAt: new(date.Now(ctx).UTC()),
		}
		if err := model.Create(ctx, &post); err != nil {
			t.Fatal(err)
		}
	}
	key := strconv.FormatInt(desk.ID, 10)

	// The section sits beside the days, and the chart splits the chosen one
	// into its subsections.
	page := admin.Get("/admin/forge?filters[category_id]="+key).AssertOK().
		AssertProp("dashboard.filters.components.1.component", "Select").
		AssertProp("dashboard.filters.components.1.name", "category_id").
		AssertProp("filters.category_id", desk.ID).
		AssertProp("filterErrors", map[string]any{}).
		AssertProp("dashboard.widgets.3.heading", "Published posts by subsection").
		AssertProp("optionLabels.category_id", "Dashboards desk")
	chart := halogentest.ChartData[widgets.PostsByCategory](t, page)
	if !slices.Equal(chart.Labels, []string{"Alpha", "Beta"}) || !slices.Equal(chart.Datasets[0].Data, []float64{1, 2}) {
		t.Errorf("the desk's chart is %v of %v", chart.Datasets[0].Data, chart.Labels)
	}

	// A section that isn't one is refused, and the chart counts every
	// section.
	refused := admin.Get("/admin/forge?filters[category_id]=999999").AssertOK().
		AssertProp("dashboard.widgets.3.heading", "Published posts by section")
	if errors := refused.Prop[map[string]string]("filterErrors"); errors["category_id"] == "" {
		t.Errorf("an unknown section has the errors %v", errors)
	}

	// The dashboard serves the select's options itself, under the sections'
	// resource's policy.
	admin.GetJSON("/admin/forge/fields/category_id/options?search=Dashboards").AssertOK().
		AssertExactJSON([]any{map[string]any{"value": key, "label": "Dashboards desk"}})
	contributor := tests.As(t, client, models.RoleContributor)
	contributor.GetJSON("/admin/forge/fields/category_id/options").AssertForbidden()
	// An editor files a contributor's posts, so the filter isn't theirs, and
	// its value is ignored.
	contributor.Get("/admin/forge?filters[category_id]=" + key).AssertOK().
		AssertPropMissing("dashboard.filters.components.1").
		AssertPropMissing("filters.category_id")
	admin.GetJSON("/admin/forge/fields/title/options").AssertNotFound()
}
