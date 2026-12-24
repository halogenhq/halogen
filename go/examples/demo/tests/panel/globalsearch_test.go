package panel

import (
	"context"
	"net/http"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/tests"
)

func TestThePaletteScopesPostsAndOpensThePageTheReaderMayUse(t *testing.T) {
	c := tests.New(t)
	search := func(role models.Role, text string) {
		browser := tests.As(t, c, role)
		groups := halogentest.AssertGlobalSearch(t, halogentest.GlobalSearch(browser, "/admin/forge", text))
		const post = "http://example.com/admin/forge/posts/2"
		switch role {
		case models.RoleAuthor:
			halogentest.AssertGlobalSearchResultMissing(t, groups, post)
			halogentest.AssertGlobalSearchResultMissing(t, groups, post+"/edit")
		case models.RoleEditor, models.RoleContributor:
			location := post
			if role == models.RoleContributor {
				location += "/edit"
			}
			result := halogentest.AssertGlobalSearchResultURL(t, groups, "posts", location)
			if len(result.Details) != 2 || result.Details[0].Label != "Tác giả" || result.Details[0].Value != "Bao Le" || result.Details[1].Label != "Chuyên mục" {
				t.Errorf("the Vietnamese details are %+v", result.Details)
			}
		}
	}
	for _, role := range []models.Role{models.RoleEditor, models.RoleContributor, models.RoleAuthor} {
		search(role, "Laravel practice")
	}
	admin := tests.As(t, c, models.RoleAdmin)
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
	groups := halogentest.AssertGlobalSearch(t, halogentest.GlobalSearch(tests.As(t, c, models.RoleAdmin), "/admin/forge", "Observability without a GC"))
	result := halogentest.AssertGlobalSearchResultURL(t, groups, "agenda-items", "http://example.com/admin/forge/meetups/1/agenda-items/3/edit")
	if len(result.Details) != 1 || result.Details[0].Value != "Rust in production: the first year" {
		t.Errorf("the slot's details are %+v", result.Details)
	}
	halogentest.AssertGlobalSearchGroupMissing(t, halogentest.AssertGlobalSearch(t, halogentest.GlobalSearch(tests.As(t, c, models.RoleModerator), "/admin/forge", "Observability")), "agenda-items")
}

// The Forge has no role that edits a slot but can't open its meetup.
func TestThePaletteLeavesOutASlotWhoseMeetupTheReaderCantOpen(t *testing.T) {
	var embargoed int64
	allowed := func() auth.Ability[models.User] {
		return func(context.Context, *models.User) error { return nil }
	}
	fixed := func(*models.Meetup) auth.Ability[models.User] {
		return func(context.Context, *models.User) error { return auth.Deny("") }
	}
	open := func(*models.AgendaItem) auth.Ability[models.User] { return allowed() }
	panels := halogen.For[models.User]()
	meetups := panels.NewResource[models.Meetup]().WithoutTenantScope().
		Policy(halogen.Policy[models.Meetup, models.User]{
			ViewAny: allowed,
			Create:  allowed,
			View: func(m *models.Meetup) auth.Ability[models.User] {
				return func(context.Context, *models.User) error {
					if m.ID == embargoed {
						return auth.Deny("")
					}
					return nil
				}
			},
			Update: fixed,
			Delete: fixed,
		}).
		Table(func(m *models.Meetup) *table.Table { return table.New(table.NewTextColumn(&m.Title)) })
	slots := panels.NewResource[models.AgendaItem]().WithoutTenantScope().
		ParentResource(meetups, func(a *models.AgendaItem) **models.Meetup { return &a.Meetup }).
		GloballySearchableAttributes(func(a *models.AgendaItem) []any { return []any{&a.Title} }).
		Policy(halogen.Policy[models.AgendaItem, models.User]{ViewAny: allowed, Create: allowed, Update: open, Delete: open}).
		Table(func(a *models.AgendaItem) *table.Table { return table.New(table.NewTextColumn(&a.Title)) })
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages,
			halogen.NewPanel("programme", allowed).Renderer(react.New()).Resources(meetups, slots))
	}))
	search := func() []halogen.GlobalSearchGroup {
		browser := tests.As(t, client, models.RoleAdmin)
		return halogentest.AssertGlobalSearch(t, halogentest.GlobalSearch(browser, "/programme", "Observability without a GC"))
	}

	const slot = "http://example.com/programme/meetups/1/agenda-items/3/edit"
	halogentest.AssertGlobalSearchResultURL(t, search(), "agenda-items", slot)
	embargoed = 1
	halogentest.AssertGlobalSearchGroupMissing(t, search(), "agenda-items")
}

func TestThePaletteShowsEventDetailsAndKeepsReadersWithTheCommunityTeam(t *testing.T) {
	c := tests.New(t)
	chief := tests.As(t, c, models.RoleAdmin)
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
	for _, role := range []models.Role{models.RoleModerator, models.RoleViewer} {
		browser := tests.As(t, c, role)
		groups := halogentest.AssertGlobalSearch(t, halogentest.GlobalSearch(browser, "/admin/forge", "anh.nguyen@example.net"))
		if role == models.RoleModerator {
			halogentest.AssertGlobalSearchResultURL(t, groups, "subscribers", base+"subscribers/1")
		} else {
			halogentest.AssertGlobalSearchGroupMissing(t, groups, "subscribers")
		}
	}
}

func TestThePaletteThrottlesEachMemberSeparately(t *testing.T) {
	c := tests.New(t).Freeze()
	editor := tests.As(t, c, models.RoleEditor)
	for range 60 {
		halogentest.GlobalSearch(editor, "/admin/forge", " ").AssertOK()
	}
	halogentest.GlobalSearch(editor, "/admin/forge", " ").AssertStatus(http.StatusTooManyRequests)
	halogentest.GlobalSearch(tests.As(t, c, models.RoleAdmin), "/admin/forge", " ").AssertOK()
}
