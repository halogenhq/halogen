package tenancy

import (
	"net/http"
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

// The titles through the newsroom's HTTP API: a token of a staff member who
// works for both titles reads The Forge's posts under The Forge's API, and a
// post of The Anvil's is no post there.

func TestAPostOfTheAnvilIsA404UnderTheForgesAPI(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := tests.Staff(t, ctx, models.RoleEditor)
	theirs := create(t, ctx, &models.Post{PublicationID: title(t, ctx, "anvil").ID, UserID: editor.ID, Title: "The Anvil's scoop", Slug: "the-anvils-scoop"})

	halogentest.AssertProblemStatus(t, halogentest.NewAPI(t, client, "admin", "/admin/forge/api", editor).Get("posts", theirs.ID), http.StatusNotFound)
	halogentest.NewAPI(t, client, "admin", "/admin/anvil/api", editor).Get("posts", theirs.ID).AssertOK()
}
