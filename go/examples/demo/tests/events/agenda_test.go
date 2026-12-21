package events

import (
	"net/url"
	"slices"
	"strconv"
	"testing"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/admin/widgets"
	"demo/models"
	"demo/tests"
)

func TestAnEditorPlansAMeetupsProgrammeUnderTheMeetup(t *testing.T) {
	client := tests.New(t)
	editor := tests.As(t, client, models.RoleEditor)
	meetup, err := model.Query[models.Meetup]().WhereEq("title", "WebAssembly beyond the browser").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	base := "/admin/forge/meetups/" + itoa(meetup.ID)

	// The meetup's pages lead to its Agenda, whose list keeps to its slots
	// under the meetup's breadcrumbs.
	view := editor.Get(base).AssertOK()
	items := view.Prop[[]schema.SubNavigationItem]("subNavigation")
	if got := subURLs(items); !slices.Equal(got, []string{base, base + "/edit", base + "/agenda-items"}) {
		t.Errorf("the meetup's sub-navigation is %v", got)
	}
	list := editor.Get(base + "/agenda-items").AssertOK()
	for _, path := range []string{base, base + "/edit", base + "/agenda-items"} {
		page := editor.Get(path).AssertOK().AssertPropMissing("subNavigationBadges")
		badges := page.ReloadOnly("subNavigationBadges").AssertOK().Prop[map[string]schema.NavigationBadge]("subNavigationBadges")
		if badge := badges[base+"/agenda-items"]; len(badges) != 1 || badge.Label != "3" || badge.Color != schema.ColorWarning {
			t.Errorf("%s agenda badge = %+v", path, badges)
		}
	}
	// The editor reads the panel in Vietnamese.
	resource := list.Prop[schema.Resource]("resource")
	if resource.Slug != "meetups/"+itoa(meetup.ID)+"/agenda-items" || len(resource.Breadcrumbs) != 2 || resource.Breadcrumbs[0].Title != "Buổi gặp mặt" || resource.Breadcrumbs[1].Title != meetup.Title {
		t.Errorf("the Agenda is %q under %+v", resource.Slug, resource.Breadcrumbs)
	}
	active := list.Prop[[]schema.SubNavigationItem]("subNavigation")
	if len(active) != 3 || active[2].IsActive == nil || !*active[2].IsActive {
		t.Errorf("the Agenda's sub-navigation is %+v", active)
	}
	slots, err := model.Query[models.AgendaItem]().WhereEq("meetup_id", meetup.ID).Count(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	if records := list.Prop[[]map[string]any]("records.data"); len(records) != slots {
		t.Errorf("the Agenda lists %d slots of the meetup's %d", len(records), slots)
	}

	// A slot that the editor adds belongs to the meetup, and the save
	// leads to its page under the meetup.
	editor.From(base+"/agenda-items/create").
		PostJSON(base+"/agenda-items", map[string]any{"title": "Raffle for a conference ticket", "starts_at": "20:30:00", "minutes": 20}).
		AssertRedirectContains(base + "/agenda-items/")
	added, err := model.Query[models.AgendaItem]().WhereEq("title", "Raffle for a conference ticket").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	if added.MeetupID != meetup.ID {
		t.Errorf("the slot belongs to meetup %d", added.MeetupID)
	}
	editor.Get(base + "/agenda-items/" + itoa(added.ID) + "/edit").AssertOK()

	// Another meetup's slot isn't reached under this one.
	other, err := model.Query[models.AgendaItem]().Where("meetup_id", "<>", meetup.ID).First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	editor.Get(base + "/agenda-items/" + itoa(other.ID)).AssertNotFound()
	editor.Get("/admin/forge/agenda-items").AssertNotFound()
}

func TestTheMeetupsViewPageListsItsProgrammeAsTheAgendaPageDoes(t *testing.T) {
	client := tests.New(t)
	editor := tests.As(t, client, models.RoleEditor)
	meetup, err := model.Query[models.Meetup]().WhereEq("title", "WebAssembly beyond the browser").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	base := "/admin/forge/meetups/" + itoa(meetup.ID)

	list := editor.Get(base + "/agenda-items").AssertOK().Prop[[]map[string]any]("records.data")
	view := editor.Get(base + "?relation=agenda_items").AssertOK()
	tabs := view.Prop[[]schema.RelationManagerTab]("relationManagers")
	if len(tabs) != 2 || tabs[0].Name != "agenda_items" || tabs[0].Icon != schema.IconListOrdered || tabs[1].Name != "issues" {
		t.Errorf("the meetup's View page has the tabs %+v", tabs)
	}
	manager := halogentest.ReadRelationManager(t, view, "agenda_items")
	keys := make([]any, len(list))
	for i, record := range list {
		keys[i] = record["id"]
	}
	manager.AssertCanSeeTableRecords(keys...).AssertCountTableRecords(len(list))
	if slug := view.Prop[string]("relationManager:agenda_items.resource.slug"); slug != "meetups/"+itoa(meetup.ID)+"/agenda-items" {
		t.Errorf("the manager's resource is %q", slug)
	}

	// A slot opens read-only under its own meetup, and another meetup's is
	// not found, as on the Agenda page.
	slot, err := model.Query[models.AgendaItem]().WhereEq("meetup_id", meetup.ID).First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	other, err := model.Query[models.AgendaItem]().Where("meetup_id", "<>", meetup.ID).First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	relation := base + "/relations/agenda_items/"
	opened := editor.GetJSON(relation + itoa(slot.ID) + "?operation=view").AssertOK().JSON[struct {
		Record map[string]any `json:"record"`
	}]()
	if opened.Record["title"] != slot.Title {
		t.Errorf("the opened slot is %v", opened.Record["title"])
	}
	editor.GetJSON(relation + itoa(other.ID) + "?operation=view").AssertNotFound()

	// The edit form writes the slots itself, so the edit page has no
	// manager, and its writes aren't routed.
	editor.Get(base + "/edit?relation=agenda_items").AssertOK().AssertPropMissing("relationManager:agenda_items")
	editor.GetJSON(relation + itoa(slot.ID)).AssertNotFound()
}

func TestAModeratorReadsTheProgrammeButTheEditorsSetIt(t *testing.T) {
	client := tests.New(t)
	organiser := tests.As(t, client, models.RoleModerator)
	meetup, err := model.Query[models.Meetup]().WhereEq("title", "WebAssembly beyond the browser").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	base := "/admin/forge/meetups/" + itoa(meetup.ID) + "/agenda-items"
	organiser.Get(base).AssertOK()
	organiser.Get(base + "/create").AssertForbidden()
	slot, err := model.Query[models.AgendaItem]().WhereEq("meetup_id", meetup.ID).First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	organiser.From(base+"/"+itoa(slot.ID)+"/edit").
		PatchJSON(base+"/"+itoa(slot.ID), map[string]any{"title": "Renamed"}).
		AssertForbidden()
}

func TestTheMeetupsListSaysWhichHaveAProgramme(t *testing.T) {
	client := tests.New(t)
	list := tests.As(t, client, models.RoleViewer).Get("/admin/forge/meetups").AssertOK()
	for i := range list.Prop[int]("records.to") {
		row := "records.data." + strconv.Itoa(i)
		planned, err := model.Query[models.AgendaItem]().WhereEq("meetup_id", list.Prop[int64](row+".id")).Exists(client.Context())
		if err != nil {
			t.Fatal(err)
		}
		list.AssertProp(row+".agenda_items_exists", planned)
	}
}

func subURLs(items []schema.SubNavigationItem) []string {
	found := make([]string, len(items))
	for i, item := range items {
		found[i], _ = url.PathUnescape(item.URL)
	}

	return found
}

func TestAgendaViewsFollowTheResourceAcrossMeetups(t *testing.T) {
	client := tests.New(t)
	editor := tests.As(t, client, models.RoleEditor).WithoutRedirects()
	const agenda = "/admin/forge/meetups/6/agenda-items"
	halogentest.ResourceAt(agenda).SaveView(t, editor.From(agenda), halogentest.View{Name: "Talks", Query: "search=web", IsDefault: true}).AssertFound()
	editor.Get(agenda).AssertRedirect(agenda + "?search=web")
	const other = "/admin/forge/meetups/7/agenda-items"
	editor.Get(other).AssertRedirect(other + "?search=web")
	view := halogentest.SavedView(t, editor.Get(other+"?search=web").AssertOK(), "Talks")
	resource := halogentest.ResourceAt(other)
	resource.UpdateView(t, editor.From(other), view.ID, map[string]any{"name": "Sessions"}).AssertFound()
	halogentest.SavedView(t, editor.Get(agenda+"?search=web").AssertOK(), "Sessions")
	resource.DeleteView(t, editor.From(other), view.ID).AssertFound()
	halogentest.AssertSavedViewMissing(t, editor.Get(agenda).AssertOK(), "Sessions")
}

func TestTheAgendaPageSumsUpItsMeetupsProgramme(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := tests.As(t, client, models.RoleEditor)
	hanoi, slots := programme(t, ctx, "Rust Hanoi", "Doors open", "Talks")
	talks, err := model.Find[models.AgendaItem](ctx, slots["Talks"])
	if err != nil {
		t.Fatal(err)
	}
	if err := model.Update(ctx, &talks, db.Values{"starts_at": "19:00:00", "confirmed": true}); err != nil {
		t.Fatal(err)
	}
	programme(t, ctx, "Rust Saigon", "Keynote", "Panel", "Social")

	page := editor.Get("/admin/forge/meetups/" + itoa(hanoi.ID) + "/agenda-items").AssertOK()
	var shown []string
	for _, stat := range halogentest.StatsOverviewData[widgets.AgendaOverview](t, page).Stats {
		shown = append(shown, stat.Label+" "+string(stat.Value)+" "+string(stat.Color))
	}
	if want := []string{"Tiết mục 2 ", "Đã xác nhận 1 warning", `Kết thúc lúc "19:15" `}; !slices.Equal(shown, want) {
		t.Errorf("the overview shows %q, want %q", shown, want)
	}
}

func TestThePrintedProgrammeIsItsMeetupsSlotsInOrder(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := tests.As(t, client, models.RoleEditor)
	hanoi, _ := programme(t, ctx, "Rust Hanoi", "Doors open", "Talks", "Social")
	programme(t, ctx, "Rust Saigon", "Keynote")

	file := halogentest.ExportRows(t, editor, "/admin/forge/meetups/"+itoa(hanoi.ID)+"/agenda-items", halogentest.ExportChoice{})
	// The editor reads Vietnamese, as the export's header does.
	title := slices.Index(file[0], "Tiêu đề")
	if title < 0 {
		t.Fatalf("the file's header is %q", file[0])
	}
	var titles []string
	for _, row := range file[1:] {
		titles = append(titles, row[title])
	}
	if want := []string{"Doors open", "Talks", "Social"}; !slices.Equal(titles, want) {
		t.Errorf("the programme lists %q, want %q", titles, want)
	}
}
