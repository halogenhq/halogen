// Package smoke walks each resource of The Forge in Go through its list,
// pages and writes, as the staff who run it, and refuses it to the staff
// whom its policy keeps out of it.
package smoke

import (
	"context"
	"fmt"
	"testing"

	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"

	"demo/admin"
	"demo/models"
	"demo/tests"
)

// staff returns the seeded staff member who first took role.
func staff(t *testing.T, client *laraveltest.Client, role models.Role) *models.User {
	t.Helper()
	user, err := model.Query[models.User]().WhereEq("role", role).OrderBy("id").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}

	return &user
}

// forge returns The Forge, the title whose panel the staff open first.
func forge(t *testing.T, client *laraveltest.Client) models.Publication {
	t.Helper()
	publication, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}

	return publication
}

// numbered returns the next of the names "<name> 1", "<name> 2" and on,
// which no record of the seed holds.
func numbered(name string) func() (string, int) {
	n := 0
	return func() (string, int) {
		n++
		return fmt.Sprintf("%s %d", name, n), n
	}
}

func TestEditorsRunThePostsThatModeratorsAndViewersRead(t *testing.T) {
	client := tests.New(t)
	publication := forge(t, client)
	editor := staff(t, client, models.RoleEditor)
	next := numbered("Smoke")
	// A new post's writer is the staff member who writes it, so the smoke
	// test's posts are the editor's.
	halogentest.AssertResourceSmoke(t, client, "admin", admin.Posts(), editor, func(ctx context.Context) (*models.Post, error) {
		title, _ := next()
		post := models.Post{PublicationID: publication.ID, UserID: editor.ID, Title: title, Slug: models.Slug(title)}
		return &post, model.Create(ctx, &post)
	}, staff(t, client, models.RoleModerator), staff(t, client, models.RoleViewer))
}

func TestEditorsKeepTheSectionsAndContributorsSeeNone(t *testing.T) {
	client := tests.New(t)
	publication := forge(t, client)
	editor := staff(t, client, models.RoleEditor)
	next := numbered("Smoke")
	halogentest.AssertResourceSmoke(t, client, "admin", admin.Categories(), editor, func(ctx context.Context) (*models.Category, error) {
		name, _ := next()
		section := models.Category{PublicationID: publication.ID, Name: name, Slug: models.Slug(name)}
		return &section, model.Create(ctx, &section)
	}, staff(t, client, models.RoleContributor), staff(t, client, models.RoleViewer))
}

func TestEditorsCurateTheTagsAndContributorsSeeNone(t *testing.T) {
	client := tests.New(t)
	publication := forge(t, client)
	editor := staff(t, client, models.RoleEditor)
	next := numbered("Smoke")
	halogentest.AssertResourceSmoke(t, client, "admin", admin.Tags(), editor, func(ctx context.Context) (*models.Tag, error) {
		name, n := next()
		tag := models.Tag{PublicationID: publication.ID, Name: name, Handle: fmt.Sprintf("smoke%d", n)}
		return &tag, model.Create(ctx, &tag)
	}, staff(t, client, models.RoleContributor), staff(t, client, models.RoleViewer))
}

func TestModeratorsManageTheSubscribersWhomAuthorsAndViewersNeverSee(t *testing.T) {
	client := tests.New(t)
	publication := forge(t, client)
	next := numbered("smoke")
	halogentest.AssertResourceSmoke(t, client, "admin", admin.Subscribers(), staff(t, client, models.RoleModerator), func(ctx context.Context) (*models.Subscriber, error) {
		_, n := next()
		subscriber := models.Subscriber{PublicationID: publication.ID, Email: fmt.Sprintf("smoke%d@example.com", n), FirstName: "Smoke", Status: models.SubscriberStatusPending, Locale: "en"}
		return &subscriber, model.Create(ctx, &subscriber)
	}, staff(t, client, models.RoleAuthor), staff(t, client, models.RoleViewer))
}

func TestEditorsSetAMeetupsProgrammeThatModeratorsRead(t *testing.T) {
	client := tests.New(t)
	editor := staff(t, client, models.RoleEditor)
	meetup, err := model.Query[models.Meetup]().WhereEq("title", "WebAssembly beyond the browser").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	next := numbered("Smoke")
	halogentest.AssertNestedResourceSmoke(t, client, "admin", admin.AgendaItems(admin.Meetups()), editor, fmt.Sprint(meetup.ID), func(ctx context.Context) (*models.AgendaItem, error) {
		title, _ := next()
		slot := models.AgendaItem{MeetupID: meetup.ID, Title: title, StartsAt: "19:00:00"}
		return &slot, model.Create(ctx, &slot)
	}, staff(t, client, models.RoleModerator))
}
