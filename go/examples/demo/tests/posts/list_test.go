package posts

import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

func TestTheStageFilterKeepsThePostsOfTheChosenStages(t *testing.T) {
	client := tests.New(t)
	editor := halogentest.ActAsFirst[models.User](t, client.Context(), "role")(client.Client.NewBrowser(), "editor")

	list := editor.Get("/admin/forge/posts").AssertOK()
	halogentest.AssertTableColumnExists(t, list, "title")
	halogentest.AssertTableFilterExists(t, list, "stage")
	halogentest.AssertCountTableRecords(t, list, 60)

	drafts := editor.Get("/admin/forge/posts?filter[stage]=draft").AssertOK()
	halogentest.AssertCountTableRecords(t, drafts, 8)
	halogentest.AssertCanSeeTableRecords(t, drafts, 58, 2)
	halogentest.AssertCanNotSeeTableRecords(t, drafts, 55, 59)

	pitches := editor.Get("/admin/forge/posts?filter[stage][]=draft&filter[stage][]=pitch&per_page=25").AssertOK()
	halogentest.AssertCountTableRecords(t, pitches, 15)
	halogentest.AssertCanSeeTableRecords(t, pitches, 58, 2)
}
