package tenancy

import (
	"context"
	"net/url"
	"slices"
	"strings"
	"testing"

	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/admin"
	"demo/models"
	"demo/tests"
)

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
	writer, bao := tests.As(t, client, models.RoleContributor), *tests.Staff(t, client.Context(), models.RoleContributor)

	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	// The case tenancy/portal-drafts opens their own draft and a colleague's.
	list := writer.Get("/write/forge/drafts").AssertOK()
	for _, record := range list.Prop[[]map[string]any]("records.data") {
		post := client.Find[models.Post](int64(record["id"].(float64)))
		if post.UserID != bao.ID || post.Published || post.PublicationID != forge.ID {
			t.Errorf("the drafts list %+v", post)
		}
	}
	// The Anvil's post and drafts.
	for _, page := range []string{"/write/forge/drafts/61/edit", "/write/anvil/drafts"} {
		writer.Get(page).AssertNotFound()
	}
}

func TestAPitchIsTheWritersAndTheTitles(t *testing.T) {
	client := tests.New(t)
	writer, bao := tests.As(t, client, models.RoleContributor), *tests.Staff(t, client.Context(), models.RoleContributor)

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
		browser := tests.As(t, client, role)
		browser.Get("/write/forge/drafts").AssertForbidden()
	}
	author := tests.As(t, client, models.RoleAuthor)
	author.Get("/write/forge/drafts").AssertOK()
}

func TestAWriterReadsThePortalInTheLanguageTheyChoose(t *testing.T) {
	client := tests.New(t)
	writer, bao := tests.As(t, client, models.RoleContributor), *tests.Staff(t, client.Context(), models.RoleContributor)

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
	saved := client.Find[models.User](bao.ID)
	if saved.PortalLocale == nil || *saved.PortalLocale != "en" || saved.Locale != bao.Locale {
		t.Fatalf("the writer's choice is saved as %+v", saved)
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
	writer, bao := tests.As(t, client, models.RoleContributor), *tests.Staff(t, client.Context(), models.RoleContributor)

	writer.From("/write/forge/drafts").PutJSON("/write/forge/locale", map[string]string{"locale": "fr"}).
		AssertUnprocessable().
		AssertInvalid("locale")
	unchanged := client.Find[models.User](bao.ID)
	if unchanged.PortalLocale != nil {
		t.Errorf("the writer's choice is %+v", unchanged.PortalLocale)
	}

	editor := tests.As(t, client, models.RoleEditor)
	editor.Get("/admin/forge").AssertOK().AssertPropMissing("panel.locales")
}

func TestThePortalsLabelsAndTitlesFollowTheWritersLanguage(t *testing.T) {
	client := tests.New(t)
	writer, bao := tests.As(t, client, models.RoleContributor), *tests.Staff(t, client.Context(), models.RoleContributor)

	drafts := writer.Get("/write/forge/drafts").AssertOK().
		AssertProp("resource.modelLabel", "bài viết").
		AssertProp("resource.pluralModelLabel", "bài viết").
		AssertProp("resource.navigationLabel", "Bài của tôi")
	if got := labels(drafts); !slices.Equal(got, []string{"Bài của tôi", "Gặp mặt"}) {
		t.Errorf("the top bar reads %q", got)
	}
	writer.Get("/write/forge/calendar").AssertOK().AssertProp("title", "Lịch gặp mặt")

	bao.PortalLocale = new("en")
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

	// The staff's panel shows the page under its own title, which the editor reads in Vietnamese.
	editor := tests.As(t, client, models.RoleEditor)
	editor.Get("/admin/forge/calendar").AssertOK().AssertProp("title", "Lịch")
}

func TestThePortalsCalendarShowsTheMeetupsWithoutTheStaffsLinks(t *testing.T) {
	client := tests.New(t)
	writer := tests.As(t, client, models.RoleContributor)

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
	writer := tests.As(t, client, models.RoleContributor)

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
	halogentest.AssertNotified(t, page, schema.StatusSuccess, "Đã gửi duyệt.")
	post := client.Find[models.Post](2)
	if post.Stage != models.StageInReview {
		t.Fatalf("the draft is %+v", post.Stage)
	}
	// The editors have it now.
	halogentest.CallAction(writer.From("/write/forge/drafts/2/edit").WithoutRedirects(), "/write/forge/drafts/2", "submit-for-review", nil).AssertForbidden()
}

func TestWritersSubmitTheirDraftsFromThePostsListToo(t *testing.T) {
	client := tests.New(t)
	writer := tests.As(t, client, models.RoleContributor)

	// Post 6 is Bao Le's published post of The Forge, and post 10 their
	// draft.
	posts := writer.From("/admin/forge/posts").WithoutRedirects()
	halogentest.CallAction(posts, "/admin/forge/posts/6", "submit-for-review", nil).AssertForbidden()
	halogentest.CallAction(posts, "/admin/forge/posts/10", "submit-for-review", nil).AssertFound()
	post := client.Find[models.Post](10)
	if post.Stage != models.StageInReview {
		t.Fatalf("the draft is %+v", post.Stage)
	}
}

// That each panel's servers refuse the other's tokens is the case security/tokens-belong-to-their-panel.
func TestAWritersPortalTokenBelongsToThePortalAlone(t *testing.T) {
	client := tests.New(t)
	author := tests.Staff(t, client.Context(), models.RoleAuthor)
	browser := tests.AsUser(halogentest.WithPasswordConfirmed(client.NewBrowser(), author), author).WithoutRedirects()

	created := browser.From("/write/forge/profile").
		PostJSON("/write/forge/access-tokens", map[string]any{"name": "Drafting", "scopes": []string{"read"}, "expiresInDays": 30}).
		AssertOK().
		AssertHeader("Cache-Control", "no-store").
		AssertJSONPath("mcpUrl", "http://example.com/write/forge/mcp").
		JSON[schema.CreatedAccessToken]()
	panel, err := db.Table("halogen_access_tokens").WhereEq("id", created.Token.ID).Value[string](client.Context(), "panel")
	if err != nil || panel != "/write" {
		t.Errorf("the token's panel is %q: %v", panel, err)
	}

	// The portal's profile lists it, and the newsroom's neither lists nor revokes it.
	if access := halogentest.ReadAIAccess(t, browser.Get("/write/forge/profile").AssertOK()); len(access.Tokens) != 1 || access.Tokens[0].Name != "Drafting" {
		t.Errorf("the portal's profile lists %+v", access.Tokens)
	}
	if access := halogentest.ReadAIAccess(t, browser.Get("/admin/forge/profile").AssertOK()); len(access.Tokens) != 0 {
		t.Errorf("the newsroom's profile lists %+v", access.Tokens)
	}
	browser.From("/admin/forge/profile").Delete("/admin/forge/access-tokens/" + created.Token.ID).AssertNotFound()
	if token, err := admin.AccessTokens.Authenticate(client.Context(), "/write", created.PlainText); err != nil || token == nil {
		t.Errorf("the portal doesn't accept its token: %v", err)
	}
}
