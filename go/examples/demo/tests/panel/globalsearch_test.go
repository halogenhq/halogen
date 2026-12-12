package panel

import (
	"net/http"
	"testing"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

func TestThePaletteScopesPostsAndOpensThePageTheReaderMayUse(t *testing.T) {
	c := tests.New(t)
	as := halogentest.ActAsFirst[models.User](t, c.Context(), "role")
	search := func(role, text string) {
		browser := as(c.Client.NewBrowser(), role)
		groups := halogentest.AssertGlobalSearch(t, halogentest.GlobalSearch(browser, "/admin/forge", text))
		const post = "http://example.com/admin/forge/posts/2"
		switch role {
		case "author":
			halogentest.AssertGlobalSearchResultMissing(t, groups, post)
			halogentest.AssertGlobalSearchResultMissing(t, groups, post+"/edit")
		case "editor", "contributor":
			location := post
			if role == "contributor" {
				location += "/edit"
			}
			result := halogentest.AssertGlobalSearchResultURL(t, groups, "posts", location)
			if len(result.Details) != 2 || result.Details[0].Label != "Tác giả" || result.Details[0].Value != "Bao Le" || result.Details[1].Label != "Chuyên mục" {
				t.Errorf("the Vietnamese details are %+v", result.Details)
			}
		}
	}
	for _, role := range []string{"editor", "contributor", "author"} {
		search(role, "Laravel practice")
	}
	admin := as(c.Client.NewBrowser(), "admin")
	admin.Get("/admin/forge").AssertOK().AssertProp("panel.globalSearch.debounce", 500).AssertProp("panel.globalSearch.keyBindings", "mod+k")
	groups := halogentest.AssertGlobalSearch(t, halogentest.GlobalSearch(admin, "/admin/forge", "real codebase"))
	if got := len(halogentest.AssertGlobalSearchGroup(t, groups, "posts")); got != 10 {
		t.Errorf("got %d matches for the excerpt", got)
	}
	halogentest.AssertGlobalSearchGroupMissing(t, halogentest.AssertGlobalSearch(t, halogentest.GlobalSearch(admin, "/admin/forge", "ESP32-C6")), "posts")
	groups = halogentest.AssertGlobalSearch(t, halogentest.GlobalSearch(admin, "/admin/anvil", "ESP32-C6"))
	halogentest.AssertGlobalSearchResultURL(t, groups, "posts", "http://example.com/admin/anvil/posts/61")
}

func TestThePaletteOpensAnAgendaItemUnderItsMeetup(t *testing.T) {
	c := tests.New(t)
	as := halogentest.ActAsFirst[models.User](t, c.Context(), "role")
	groups := halogentest.AssertGlobalSearch(t, halogentest.GlobalSearch(as(c.Client.NewBrowser(), "admin"), "/admin/forge", "Observability without a GC"))
	result := halogentest.AssertGlobalSearchResultURL(t, groups, "agenda-items", "http://example.com/admin/forge/meetups/1/agenda-items/3/edit")
	if len(result.Details) != 1 || result.Details[0].Value != "Rust in production: the first year" {
		t.Errorf("the slot's details are %+v", result.Details)
	}
	halogentest.AssertGlobalSearchGroupMissing(t, halogentest.AssertGlobalSearch(t, halogentest.GlobalSearch(as(c.Client.NewBrowser(), "moderator"), "/admin/forge", "Observability")), "agenda-items")
}

func TestThePaletteShowsEventDetailsAndKeepsReadersWithTheCommunityTeam(t *testing.T) {
	c := tests.New(t)
	as := halogentest.ActAsFirst[models.User](t, c.Context(), "role")
	chief := as(c.Client.NewBrowser(), "admin")
	search := func(text string) []halogen.GlobalSearchGroup {
		return halogentest.AssertGlobalSearch(t, halogentest.GlobalSearch(chief, "/admin/forge", text))
	}
	if groups := search("   "); len(groups) != 0 {
		t.Errorf("empty search returned %+v", groups)
	}
	const base = "http://example.com/admin/forge/"
	meetup := halogentest.AssertGlobalSearchResultURL(t, search("Rust in production"), "meetups", base+"meetups/1/edit")
	if len(meetup.Details) != 2 || meetup.Details[0].Value != "The Forge Loft" || meetup.Details[1].Label != "Date" {
		t.Errorf("the meetup details are %+v", meetup.Details)
	}
	halogentest.AssertGlobalSearchResultURL(t, search("Hanoi"), "venues", base+"venues/1")
	for _, role := range []string{"moderator", "viewer"} {
		browser := as(c.Client.NewBrowser(), role)
		groups := halogentest.AssertGlobalSearch(t, halogentest.GlobalSearch(browser, "/admin/forge", "anh.nguyen@example.net"))
		if role == "moderator" {
			halogentest.AssertGlobalSearchResultURL(t, groups, "subscribers", base+"subscribers/1")
		} else {
			halogentest.AssertGlobalSearchGroupMissing(t, groups, "subscribers")
		}
	}
}

func TestThePaletteThrottlesEachMemberSeparately(t *testing.T) {
	c := tests.New(t)
	as := halogentest.ActAsFirst[models.User](t, c.Context(), "role")
	editor := as(c.Client.NewBrowser(), "editor")
	for range 60 {
		halogentest.GlobalSearch(editor, "/admin/forge", " ").AssertOK()
	}
	halogentest.GlobalSearch(editor, "/admin/forge", " ").AssertStatus(http.StatusTooManyRequests)
	halogentest.GlobalSearch(as(c.Client.NewBrowser(), "admin"), "/admin/forge", " ").AssertOK()
}
