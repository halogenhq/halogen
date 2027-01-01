package panel

import (
	"fmt"
	"strings"
	"testing"

	webhooks "github.com/halogenhq/halogen-webhooks/go"
	"github.com/halogenhq/halogen-webhooks/go/webhookstest"
	"go.laravel.com/crypt"
	"go.laravel.com/db"
	"go.laravel.com/httpclienttest"
	"go.laravel.com/model"
	"go.laravel.com/queuetest"

	"halogenhq.dev/halogen/halogentest"

	"demo/events"
	"demo/models"
	"demo/tests"
)

// The module's own tests cover the lists, the tries and the actions.
func TestTheEditorsAndTheAdminsSeeTheWebhooksAndTheRestDont(t *testing.T) {
	client := tests.New(t)
	for _, page := range []string{"webhooks", "webhook-deliveries", "received-webhooks"} {
		url := "/admin/forge/operations/" + page
		for _, role := range []models.Role{models.RoleAdmin, models.RoleEditor} {
			tests.As(t, client, role).Get(url).AssertOK()
		}
		for _, role := range []models.Role{models.RoleAuthor, models.RoleModerator, models.RoleViewer} {
			tests.As(t, client, role).Get(url).AssertForbidden()
		}
	}
}

// A post that an editor publishes goes to the partners of its title alone,
// with its address on the website.
func TestAPublishedPostReachesTheTitlesPartners(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	forge := tests.Forge(t, ctx)
	anvil, err := model.Query[models.Publication]().WhereEq("slug", "anvil").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	// The seed's own partners aren't asked.
	if _, err := model.Query[webhooks.Endpoint]().Update(ctx, db.Values{"is_active": false}); err != nil {
		t.Fatal(err)
	}
	for title, url := range map[int64]string{forge.ID: "https://digest.example/hooks", anvil.ID: "https://solder.example/hooks"} {
		if err := model.Create(ctx, &webhooks.Endpoint{
			Tenant: new(fmt.Sprintf("Publication:%d", title)), Name: "Partner", URL: url,
			Events: db.NewJSON([]string{"post.published", "post.withdrawn"}), Secret: crypt.NewEncrypted("a-secret-of-the-test"), IsActive: true,
		}); err != nil {
			t.Fatal(err)
		}
	}
	post, err := model.Query[models.Post]().WhereEq("publication_id", forge.ID).WhereEq("published", false).
		WhereEq("stage", models.StageReady).WhereEq("visibility", models.VisibilityPublic).First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	sent := httpclienttest.New(client).Respond("https://digest.example/hooks", httpclienttest.Status(200))

	editor := tests.As(t, client, models.RoleEditor).From("/admin/forge/posts")
	halogentest.CallAction(editor, fmt.Sprintf("/admin/forge/posts/%d", post.ID), "publish", nil).AssertRedirect("/admin/forge/posts")

	sent.AssertSentCount(1)
	sent.AssertSent(func(req *httpclienttest.Request) bool {
		data, _ := req.Data()["data"].(map[string]any)
		url, _ := data["url"].(string)

		return req.URL == "https://digest.example/hooks" && req.Data()["type"] == "post.published" &&
			data["title"] == post.Title && strings.HasSuffix(url, "/read/forge/"+post.Slug)
	})
}

// The partners hear of a post that goes behind the members' door, and
// nothing of one that they never saw.
func TestThePartnersHearOnlyOfThePostsThatEveryoneReads(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	forge := tests.Forge(t, ctx)
	queue := queuetest.New(client)
	update := func(post *models.Post, values db.Values) {
		t.Helper()
		if err := model.Update(ctx, post, values); err != nil {
			t.Fatal(err)
		}
	}
	first := func(published bool, visibility models.Visibility) *models.Post {
		t.Helper()
		post, err := model.Query[models.Post]().WhereEq("publication_id", forge.ID).
			WhereEq("published", published).WhereEq("visibility", visibility).First(ctx)
		if err != nil {
			t.Fatal(err)
		}

		return &post
	}

	update(first(false, models.VisibilityMembers), db.Values{"published": true})
	open := first(true, models.VisibilityPublic)
	update(open, db.Values{"title": "Another headline"})
	if sent := queue.Pushed[webhooks.SendEvent](); len(sent) != 0 {
		t.Fatalf("the partners hear of %d posts", len(sent))
	}

	update(open, db.Values{"visibility": models.VisibilityMembers})
	webhookstest.AssertWebhookSent[events.PostWithdrawn](queue)
	update(open, db.Values{"visibility": models.VisibilityPublic})
	webhookstest.AssertWebhookSent[events.PostPublished](queue)
}

// A bounce stops the newsletter to the address in each title, and a call
// without the provider's signature changes nothing.
func TestABounceStopsTheNewsletterToTheReader(t *testing.T) {
	const (
		bounce    = `{"type":"bounce","email":"reader@example.net","reason":"550 No such mailbox"}`
		signature = "2dfb20760c486dc2d2b014d37e6f38fbea4b0535a91d74add068b0d18eb68d2c"
	)
	client := tests.New(t)
	ctx := client.Context()
	titles, err := model.Query[models.Publication]().Get(ctx)
	if err != nil {
		t.Fatal(err)
	}
	for _, title := range titles {
		if err := model.Create(ctx, &models.Subscriber{
			PublicationID: title.ID, Email: "reader@example.net", Status: models.SubscriberStatusSubscribed, Interests: db.NewJSON([]string{}),
		}); err != nil {
			t.Fatal(err)
		}
	}
	bounced := func() int {
		t.Helper()
		count, err := model.Query[models.Subscriber]().WhereEq("email", "reader@example.net").WhereEq("status", models.SubscriberStatusBounced).Count(ctx)
		if err != nil {
			t.Fatal(err)
		}

		return count
	}

	client.WithHeader("Signature", strings.Repeat("0", 64)).PostBody("/webhooks/newsletter", "application/json", []byte(bounce)).AssertStatus(500)
	if count := bounced(); count != 0 {
		t.Fatalf("a call with a false signature marked %d readers", count)
	}
	client.WithHeader("Signature", signature).PostBody("/webhooks/newsletter", "application/json", []byte(bounce)).AssertOK()
	if count := bounced(); count != len(titles) {
		t.Errorf("the bounce marked %d readers", count)
	}
	tests.As(t, client, models.RoleEditor).Get("/admin/forge/operations/received-webhooks?search=reader@example.net").AssertOK().
		AssertProp("records.total", 1).
		AssertProp("records.data.0.event", "bounce")
}
