package posts

import (
	"fmt"
	"testing"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/model"

	redirects "github.com/halogenhq/halogen-redirects/go"
	settings "github.com/halogenhq/halogen-settings/go"

	"demo/admin"
	"demo/models"
	"demo/tests"
)

// The website reads a post outside the panels, at its title's slug and its
// own, from its publication time through its last day, with the publisher's
// JSON-LD from the publication's settings.

func TestTheWebsiteShowsAPublicPostUnderItsTitlesSlugAndItsOwn(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	forge := tests.Forge(t, ctx)
	author := tests.Staff(t, ctx, models.RoleAuthor)
	now := date.Now(ctx)
	post := func(title string, change func(p *models.Post)) models.Post {
		t.Helper()
		p := models.Post{
			PublicationID: forge.ID,
			UserID:        author.ID,
			Title:         title,
			Excerpt:       new("What a year of Tokio taught one team."),
			Content:       new("<h2>The runtime held</h2><p>Three services moved in a quarter.</p>"),
			Published:     true,
			PublishedAt:   new(now.Add(-time.Hour)),
			Visibility:    models.VisibilityPublic,
		}
		if change != nil {
			change(&p)
		}
		if err := model.Create(ctx, &p); err != nil {
			t.Fatal(err)
		}

		return p
	}
	public := post("Async Rust in production", nil)
	lastDay := post("Rust 1.92 lands", func(p *models.Post) { p.ExpiresOn = new(date.Of(now)) })
	guest := client.NewBrowser()

	guest.Get("/read/forge/async-rust-in-production").AssertOK().
		AssertSee("<title>Async Rust in production · The Forge</title>").
		AssertSee("What a year of Tokio taught one team.").
		AssertSee("By " + author.Name).
		AssertSee("<h2>The runtime held</h2><p>Three services moved in a quarter.</p>")
	guest.Get("/read/forge/" + lastDay.Slug).AssertOK()

	// The Anvil has no post of that slug.
	guest.Get("/read/anvil/" + public.Slug).AssertNotFound()
	guest.Get("/read/nowhere/" + public.Slug).AssertNotFound()

	for _, hidden := range []models.Post{
		post("Unfinished", func(p *models.Post) { p.Published, p.PublishedAt = false, nil }),
		post("For members", func(p *models.Post) { p.Visibility = models.VisibilityMembers }),
		post("For the staff", func(p *models.Post) { p.Visibility = models.VisibilityPrivate }),
		post("Out on Friday", func(p *models.Post) { p.PublishedAt = new(now.Add(time.Hour)) }),
		post("Last week's offer", func(p *models.Post) { p.ExpiresOn = new(date.Of(now).AddDays(-1)) }),
	} {
		guest.Get("/read/forge/" + hidden.Slug).AssertNotFound()
	}

	// Any other address is a 404, outside the panels as inside them.
	guest.Get("/forge/posts/" + public.Slug).AssertNotFound()
}

func TestTheWebsiteFollowsNoStoredAddressThatTheRedirectsFormRefuses(t *testing.T) {
	client := tests.New(t)
	guest := client.NewBrowser()
	for i, address := range []string{"//elsewhere.example", `/\elsewhere.example`, "/\t/elsewhere.example", "https://elsewhere.example"} {
		from := fmt.Sprintf("/offer-%d", i)
		if err := model.Create(client.Context(), &redirects.Redirect{FromPath: from, ToPath: address}); err != nil {
			t.Fatal(err)
		}
		guest.Get(from).AssertNotFound()
	}
}

func TestAPublicPostCarriesThePublishersJSONLDWhichNoValueBreaksOutOf(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	forge := tests.Forge(t, ctx)
	author := tests.Staff(t, ctx, models.RoleAuthor)
	post := models.Post{
		PublicationID: forge.ID, UserID: author.ID, Title: "Async Rust in production",
		Published: true, PublishedAt: new(date.Now(ctx).Add(-time.Hour)), Visibility: models.VisibilityPublic,
	}
	if err := model.Create(ctx, &post); err != nil {
		t.Fatal(err)
	}
	publication := admin.Settings{}.Defaults()
	if err := settings.Save(ctx, &publication); err != nil {
		t.Fatal(err)
	}
	guest := client.NewBrowser()
	guest.Get("/read/forge/async-rust-in-production").AssertOK().AssertDontSee("application/ld+json")

	publication.StructuredData = new(`{"@context":"https://schema.org","@type":"NewsMediaOrganization",` +
		`"name":"The Forge</script><script>alert(1)</script>"}`)
	if err := settings.Save(ctx, &publication); err != nil {
		t.Fatal(err)
	}
	guest.Get("/read/forge/async-rust-in-production").AssertOK().
		AssertSee(`<script type="application/ld+json">{"@context":"https://schema.org","@type":"NewsMediaOrganization",` +
			`"name":"The Forge\u003c/script\u003e\u003cscript\u003ealert(1)\u003c/script\u003e"}</script>`).
		AssertDontSee("<script>alert(1)")
}
