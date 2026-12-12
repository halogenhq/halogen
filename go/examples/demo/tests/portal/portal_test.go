// Package portal tests the contributors' portal at /write: its way in
// through the magazine's login page, a writer's drafts under the title they
// write for, its languages and its words, and the draft that goes to the
// editors from its edit page.
package portal

import (
	"context"
	"net/url"
	"slices"
	"strings"
	"testing"

	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/tests"
)

// as returns the browser of the seeded staff member who first took role,
// such as Bao Le, the first freelance writer, and that member.
func as(t *testing.T, client interface{ Context() context.Context }, browser *webtest.Client, role models.Role) (*webtest.Client, models.User) {
	t.Helper()
	member, err := model.Query[models.User]().WhereEq("role", role).OrderBy("id").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}

	return halogentest.ActAsFirst[models.User](t, client.Context(), "role")(browser, string(role)), member
}

// labels returns the labels of the portal's top bar, in their order.
func labels(page *webtest.Response) []string {
	var labels []string
	for _, group := range page.Prop[[]schema.NavigationGroup]("panel.navigation") {
		for _, item := range group.Items {
			labels = append(labels, item.Label)
		}
	}

	return labels
}

func TestAWriterWorksOnTheirOwnUnpublishedPostsOfTheTitle(t *testing.T) {
	client := tests.New(t)
	writer, bao := as(t, client, client.Client.NewBrowser(), models.RoleContributor)

	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	list := writer.Get("/write/forge/drafts").AssertOK().AssertInertia("Halogen/Resources/Index").AssertProp("records.total", 8)
	for _, record := range list.Prop[[]map[string]any]("records.data") {
		post, err := model.Find[models.Post](client.Context(), int64(record["id"].(float64)))
		if err != nil || post.UserID != bao.ID || post.Published || post.PublicationID != forge.ID {
			t.Errorf("the drafts list %+v, %v", post, err)
		}
	}
	writer.Get("/write/forge/drafts/2/edit").AssertOK().AssertInertia("Halogen/Resources/Edit")
	// A colleague's post, their own published post and The Anvil's.
	for _, page := range []string{"/write/forge/drafts/1/edit", "/write/forge/drafts/6/edit", "/write/forge/drafts/61/edit", "/write/anvil/drafts"} {
		writer.Get(page).AssertNotFound()
	}
}

func TestAPitchIsTheWritersAndTheTitles(t *testing.T) {
	client := tests.New(t)
	writer, bao := as(t, client, client.Client.NewBrowser(), models.RoleContributor)

	writer.From("/write/forge/drafts/create").WithoutRedirects().
		PostJSON("/write/forge/drafts", map[string]any{"title": "Rust on the edge in Da Nang", "stage": "pitch", "excerpt": nil, "content": nil}).
		AssertFound()
	pitch, err := model.Query[models.Post]().WhereEq("title", "Rust on the edge in Da Nang").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	if pitch.UserID != bao.ID || pitch.PublicationID != forge.ID || pitch.Stage != models.StagePitch || pitch.Published {
		t.Errorf("the pitch is %+v", pitch)
	}
}

func TestAWriterLogsInOnTheMagazinesPageAndStartsOnTheirDrafts(t *testing.T) {
	client := tests.New(t)
	guest := client.Client.NewBrowser().WithoutRedirects()

	guest.Get("/write").AssertRedirect("/login")
	guest.Get("/write/forge/drafts").AssertRedirect("/login")
	page := guest.Get("/login").AssertOK()
	for _, want := range []string{`<a href="/write/register">`, `<a href="/admin/login">`, `name="_token"`} {
		if !strings.Contains(page.Body, want) {
			t.Errorf("the login page doesn't hold %s:\n%s", want, page.Body)
		}
	}
	guest.From("/login").Post("/login", url.Values{"email": {"contributor@example.com"}, "password": {"wrong"}}).
		AssertRedirectBackWithErrors("email")
	guest.From("/login").Post("/login", url.Values{"email": {"Contributor@example.com"}, "password": {"password"}}).
		AssertRedirect("/write/forge/drafts")
	guest.Get("/write").AssertRedirect("/write/forge")
	guest.Get("/write/forge").AssertRedirect("/write/forge/drafts")
	guest.Get("/write/forge/drafts").AssertOK()
}

func TestThePortalIsTheWritersAlone(t *testing.T) {
	client := tests.New(t)
	for _, role := range []models.Role{models.RoleEditor, models.RoleModerator, models.RoleViewer} {
		browser, _ := as(t, client, client.Client.NewBrowser(), role)
		browser.Get("/write/forge/drafts").AssertForbidden()
	}
	author, _ := as(t, client, client.Client.NewBrowser(), models.RoleAuthor)
	author.Get("/write/forge/drafts").AssertOK()
}

func TestAWriterReadsThePortalInTheLanguageTheyChoose(t *testing.T) {
	client := tests.New(t)
	writer, bao := as(t, client, client.Client.NewBrowser(), models.RoleContributor)

	drafts := writer.Get("/write/forge/drafts").AssertOK().AssertProp("panel.locale", "vi")
	if got := drafts.Prop[[]string]("panel.locales"); !slices.Equal(got, []string{"vi", "en"}) {
		t.Errorf("the user menu offers %v", got)
	}
	switched := writer.From("/write/forge/drafts/create").WithoutRedirects().
		PutJSON("/write/forge/locale", map[string]string{"locale": "en"}).
		AssertRedirect("/write/forge/drafts/create").
		AssertCookie("halogen_locale", "en")
	if chosen := switched.Cookie("halogen_locale"); chosen == nil || chosen.Path != "/write" {
		t.Errorf("the browser keeps the choice as %+v, not under the portal's path", chosen)
	}
	saved, err := model.Find[models.User](client.Context(), bao.ID)
	if err != nil || saved.PortalLocale == nil || *saved.PortalLocale != "en" || saved.Locale != bao.Locale {
		t.Fatalf("the writer's choice is saved as %+v, %v", saved, err)
	}
	writer.Get("/write/forge/drafts").AssertOK().AssertProp("panel.locale", "en")

	// Their account keeps the choice for another browser.
	elsewhere := client.Client.NewBrowser().WithContext(func(ctx context.Context) context.Context {
		return halogentest.WithMultiFactorChallengePassed(ctx, &saved)
	})
	page := elsewhere.Get("/write/forge/drafts").AssertOK().AssertProp("panel.locale", "en")
	if !strings.Contains(page.Body, `<html lang="en"`) {
		t.Errorf("the page isn't in English:\n%s", page.Body)
	}
}

func TestThePortalOffersOnlyItsOwnLanguages(t *testing.T) {
	client := tests.New(t)
	writer, bao := as(t, client, client.Client.NewBrowser(), models.RoleContributor)

	writer.From("/write/forge/drafts").PutJSON("/write/forge/locale", map[string]string{"locale": "fr"}).
		AssertUnprocessable().
		AssertInvalid("locale")
	unchanged, err := model.Find[models.User](client.Context(), bao.ID)
	if err != nil || unchanged.PortalLocale != nil {
		t.Errorf("the writer's choice is %+v, %v", unchanged.PortalLocale, err)
	}

	editor, _ := as(t, client, client.Client.NewBrowser(), models.RoleEditor)
	editor.Get("/admin/forge").AssertOK().AssertPropMissing("panel.locales")
}

func TestThePortalsLabelsAndTitlesFollowTheWritersLanguage(t *testing.T) {
	client := tests.New(t)
	writer, bao := as(t, client, client.Client.NewBrowser(), models.RoleContributor)

	drafts := writer.Get("/write/forge/drafts").AssertOK().
		AssertProp("resource.modelLabel", "bài viết").
		AssertProp("resource.pluralModelLabel", "bài viết").
		AssertProp("resource.navigationLabel", "Bài của tôi")
	if got := labels(drafts); !slices.Equal(got, []string{"Bài của tôi", "Gặp mặt"}) {
		t.Errorf("the top bar reads %q", got)
	}
	writer.Get("/write/forge/calendar").AssertOK().AssertProp("title", "Lịch gặp mặt")

	english := "en"
	bao.PortalLocale = &english
	reader := client.Client.NewBrowser().WithContext(func(ctx context.Context) context.Context {
		return halogentest.WithMultiFactorChallengePassed(ctx, &bao)
	})
	drafts = reader.Get("/write/forge/drafts").AssertOK().
		AssertProp("resource.modelLabel", "post").
		AssertProp("resource.pluralModelLabel", "posts").
		AssertProp("resource.navigationLabel", "My posts")
	if got := labels(drafts); !slices.Equal(got, []string{"My posts", "Meetups"}) {
		t.Errorf("the top bar reads %q", got)
	}
	reader.Get("/write/forge/calendar").AssertOK().AssertProp("title", "Meetup calendar")

	// The staff's panel shows the page under its own title.
	editor, _ := as(t, client, client.Client.NewBrowser(), models.RoleEditor)
	editor.Get("/admin/forge/calendar").AssertOK().AssertProp("title", "Calendar")
}

func TestThePortalsCalendarShowsTheMeetupsWithoutTheStaffsLinks(t *testing.T) {
	client := tests.New(t)
	writer, _ := as(t, client, client.Client.NewBrowser(), models.RoleContributor)

	calendar := writer.Get("/write/forge/calendar").AssertOK().AssertInertia("Calendar").AssertProp("props.moveUrl", nil)
	for _, week := range calendar.Prop[[][]map[string]any]("props.weeks") {
		for _, day := range week {
			for _, event := range day["events"].([]any) {
				if event := event.(map[string]any); event["kind"] != "meetup" || event["url"] != nil || event["meetup"] != nil {
					t.Errorf("the portal's calendar shows %v", event)
				}
			}
		}
	}
}

func TestADraftGoesToTheEditorsFromItsEditPage(t *testing.T) {
	client := tests.New(t)
	writer, _ := as(t, client, client.Client.NewBrowser(), models.RoleContributor)

	edit := writer.Get("/write/forge/drafts/2/edit").AssertOK()
	actions := edit.Prop[[]schema.ActionItem]("headerActions")
	var names []string
	for _, item := range actions {
		if item.Action != nil {
			names = append(names, item.Action.Name)
			if item.Action.Name == "submit-for-review" && (item.Action.Label != "Gửi biên tập viên duyệt" || item.Action.Color != schema.ColorPrimary || item.Action.View != schema.ActionViewButton) {
				t.Errorf("the edit page's button is %+v", item.Action)
			}
		}
	}
	if !slices.Equal(names, []string{"delete", "submit-for-review"}) {
		t.Errorf("the edit page's header holds %v", names)
	}
	page := halogentest.CallAction(writer.From("/write/forge/drafts/2/edit"), "/write/forge/drafts/2", "submit-for-review", nil).AssertOK()
	halogentest.AssertNotified(t, page, schema.StatusSuccess, "Sent for review.")
	post, err := model.Find[models.Post](client.Context(), 2)
	if err != nil || post.Stage != models.StageInReview {
		t.Fatalf("the draft is %+v, %v", post.Stage, err)
	}
	// The editors have it now.
	halogentest.CallAction(writer.From("/write/forge/drafts/2/edit").WithoutRedirects(), "/write/forge/drafts/2", "submit-for-review", nil).AssertForbidden()
}

func TestWritersSubmitTheirDraftsFromThePostsListToo(t *testing.T) {
	client := tests.New(t)
	writer, _ := as(t, client, client.Client.NewBrowser(), models.RoleContributor)

	// Post 6 is Bao Le's published post of The Forge, and post 10 their
	// draft.
	posts := writer.From("/admin/forge/posts").WithoutRedirects()
	halogentest.CallAction(posts, "/admin/forge/posts/6", "submit-for-review", nil).AssertForbidden()
	halogentest.CallAction(posts, "/admin/forge/posts/10", "submit-for-review", nil).AssertFound()
	post, err := model.Find[models.Post](client.Context(), 10)
	if err != nil || post.Stage != models.StageInReview {
		t.Fatalf("the draft is %+v, %v", post.Stage, err)
	}
}
