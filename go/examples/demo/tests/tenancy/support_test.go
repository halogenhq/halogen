// Package tenancy holds The Forge's titles to their own records, members
// and background work: an editor of The Forge reaches nothing of The
// Anvil's, a writer opens The Forge alone, an admin launches a title and
// edits its profile, and a save's queued work knows its title. It also
// tests the contributors' portal at /write, walks each resource through its
// list, pages and writes as the staff who run it, and holds the fixture
// panels of what the magazine places nowhere: tenants and panels on hosts
// of their own, and records that a store of their own keeps.
package tenancy

import (
	"context"
	"testing"

	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"demo/models"
)

// title returns the seeded title whose slug is slug.
func title(t *testing.T, ctx context.Context, slug string) *models.Publication {
	t.Helper()
	publication, err := model.Query[models.Publication]().WhereEq("slug", slug).First(ctx)
	if err != nil {
		t.Fatal(err)
	}

	return &publication
}

// staff returns the seeded staff member who first took role.
func staff(t *testing.T, client *laraveltest.Client, role models.Role) *models.User {
	t.Helper()
	user, err := model.Query[models.User]().WhereEq("role", role).OrderBy("id").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}

	return &user
}

// create creates record, failing the test when it can't.
func create[M any](t *testing.T, ctx context.Context, record *M) *M {
	t.Helper()
	if err := model.Create(ctx, record); err != nil {
		t.Fatal(err)
	}

	return record
}
