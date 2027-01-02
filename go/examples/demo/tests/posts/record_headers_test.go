package posts

import (
	"fmt"
	"strings"
	"testing"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"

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

func TestTheCommentsPageLinksToANewCommentOnItsPost(t *testing.T) {
	client := tests.New(t)
	post := client.Find[models.Post](5)
	page := tests.As(t, client, models.RoleAdmin).Get(fmt.Sprintf("/admin/forge/posts/%d/comments", post.ID)).AssertOK()

	comments := halogentest.ReadRelationManager(t, page, "comments").Table
	if url := comments.HeaderActionStates["add-comment"].URL; url == nil || !strings.HasPrefix(*url, "/admin/forge/comments/create?") {
		t.Errorf("the header's actions have the states %+v", comments.HeaderActionStates)
	}
}
