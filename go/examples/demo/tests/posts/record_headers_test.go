package posts

import (
	"fmt"
	"testing"

	"go.laravel.com/model"

	"demo/models"
	"demo/tests"
)

func TestTheSEOPreviewsHeaderEditsAndSharesThePost(t *testing.T) {
	client := tests.New(t)
	draft, err := model.Query[models.Post]().WhereEq("published", false).WhereNull("deleted_at").WhereEq("publication_id", 1).OrderBy("id").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	record := fmt.Sprintf("/admin/forge/posts/%d", draft.ID)

	tests.As(t, client, models.RoleAdmin).Get(record+"/seo-preview").AssertOK().
		AssertProp("page.headerActions.0.name", "edit").
		AssertProp("page.headerActions.1.name", "share-preview").
		AssertProp("actionStates.edit.url", record+"/edit").
		AssertProp("actionRecord.resource", "posts").
		AssertProp("actionRecord.key", fmt.Sprint(draft.ID)).
		AssertProp("actionRecord.title", draft.Title)
}
